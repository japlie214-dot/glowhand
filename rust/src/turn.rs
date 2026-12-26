//! Whose turn it is, as with a chess clock. While the glow is on, their own mouse and keyboard are watched: at the first touch the
//! computer is the person's, and the agent's command waits in the middle of what it does. When they have been still for a while it goes on
//! where it was. Only that they press or move is noted, and in which window; never what.
use crate::error::{x, Fail, R};
use crate::glow::{self, dir};
use crate::x::{sleep, Rect, X};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime};
use x11rb::connection::Connection;
use x11rb::protocol::xinput::{self as xi, ConnectionExt as _};
use x11rb::protocol::Event;

/// The pointer was only moved out of the way: so long they have to be still.
const MOVED: Duration = Duration::from_millis(2500);
/// They pressed or typed something: whoever works makes pauses. Of 4,000 made-up turns 3 s cut short 4 in 10 and 8 s 1 in 30.
const USED: Duration = Duration::from_millis(8000);
/// Twice the longest pause they have made so far, as some read before they go on; but no longer than this.
const SLOWEST: Duration = Duration::from_millis(20_000);
/// The end is counted down, so that they can keep their turn with a touch.
pub const COUNTED: Duration = Duration::from_millis(3000);
/// Nobody is waited for longer than this in one command.
const LONGEST: Duration = Duration::from_secs(600);
/// A knock on the table moves a mouse as well: less than so much, within so short a time, is no turn.
const KNOCK: (f64, Duration) = (15.0, Duration::from_millis(600));
/// After an answer to a question the hand leaves the mouse.
const AFTER_ANSWER: Duration = Duration::from_millis(1500);

/// HAND_REST=20 makes it 20 s, for somebody who wants more time.
fn used() -> Duration {
    static SET: std::sync::OnceLock<Duration> = std::sync::OnceLock::new();
    *SET.get_or_init(|| std::env::var("HAND_REST").ok().and_then(|v| v.parse().ok()).filter(|s| (1..=20).contains(s)).map_or(USED, Duration::from_secs))
}

pub const CODE: &str = "THEIR_TURN";
const TURN: &str = "turn";
const WAITING: &str = "yielding";
/// The window they last worked in themselves.
const OWN: &str = "own";

pub struct Theirs { last: Instant, used: bool, gap: Duration }
impl Theirs {
    fn rest(&self) -> Duration { if self.used { (self.gap * 2).clamp(used(), SLOWEST) } else { MOVED.min(used()) } }
    fn left(&self, now: Instant) -> Duration { self.rest().saturating_sub(now.duration_since(self.last)) }
    fn touch(&mut self, now: Instant, used: bool) {
        if self.used { self.gap = self.gap.max(now.duration_since(self.last)) }
        self.used |= used;
        self.last = now;
    }
}
static NOW: Mutex<Option<Theirs>> = Mutex::new(None);
fn now<T>(f: impl FnOnce(&mut Option<Theirs>) -> T) -> T { f(&mut NOW.lock().unwrap_or_else(|e| e.into_inner())) }

// ----- in the glow: the one who watches -----
fn touched(used: bool, window: u32) {
    let at = Instant::now();
    now(|t| match t {
        Some(t) => t.touch(at, used),
        None => { *t = Some(Theirs { last: at, used, gap: Duration::ZERO }); let _ = std::fs::write(dir().join(TURN), ""); }
    });
    if used && window != 0 { let _ = std::fs::write(dir().join(format!("touched-{window}")), ""); let _ = std::fs::write(dir().join(OWN), window.to_string()); }
}
/// A list or a menu that the agent has open would swallow their first press, which only closes it: it is closed for them. What was open
/// before they touched anything is not theirs.
fn clear_the_way(s: &X) {
    use x11rb::protocol::xproto::{KEY_PRESS_EVENT, KEY_RELEASE_EVENT};
    use x11rb::protocol::xtest::ConnectionExt as _;
    if !(s.mouse_seized() || s.seized()) || !s.popups().into_iter().any(|p| s.is_menu(p)) { return }
    let Some(&esc) = s.codes_of(0xff1b).first() else { return };
    glow::own_escape();
    for kind in [KEY_PRESS_EVENT, KEY_RELEASE_EVENT] { let _ = s.c.xtest_fake_input(kind, esc, 0, s.root, 0, 0, 0); }
    let _ = s.c.flush();
}
/// Their turn is over at once: they said so, or everything has ended.
pub fn over() { now(|t| *t = None); let _ = std::fs::remove_file(dir().join(TURN)); }
/// Looks at the clock. How long it is still their turn, if it is.
pub fn clock() -> Option<Duration> {
    let left = now(|t| t.as_ref().map(|t| t.left(Instant::now())))?;
    if left.is_zero() { over(); return None }
    Some(left)
}
/// Where the sign is that they can press to end their turn.
static SIGN: Mutex<Option<Rect>> = Mutex::new(None);
pub fn sign(at: Option<Rect>) { *SIGN.lock().unwrap_or_else(|e| e.into_inner()) = at }

/// Where the button is with which they can tell the agent something.
/// It, and the card it is on.
static BUTTON: Mutex<Option<(Rect, Rect)>> = Mutex::new(None);
pub fn button(at: Option<(Rect, Rect)>) { *BUTTON.lock().unwrap_or_else(|e| e.into_inner()) = at }

/// Runs beside the glow for as long as it is there.
pub fn watch() -> R<()> {
    let s = X::open()?;
    let doing = "watching for the person's own mouse and keyboard";
    x(x(s.c.xinput_xi_query_version(2, 2), doing)?.reply(), doing)?;
    over();
    if crate::ask::idle(&s).is_some_and(|i| i < Duration::from_secs(2)) { touched(false, 0) }
    let mask = xi::XIEventMask::RAW_KEY_PRESS | xi::XIEventMask::RAW_BUTTON_PRESS | xi::XIEventMask::RAW_MOTION;
    x(x(s.c.xinput_xi_select_events(s.root, &[xi::EventMask { deviceid: xi::Device::ALL_MASTER.into(), mask: vec![mask] }]), doing)?.check(), doing)?;
    let mut devices = Devices::default();
    let (mut way, mut began, mut asked) = (0.0, Instant::now(), None::<Instant>);
    loop {
        let e = x(s.c.wait_for_event(), doing)?;
        let (source, used, far) = match &e {
            Event::XinputRawKeyPress(e) => (e.sourceid, true, 0.0),
            // the wheel is a button as well
            Event::XinputRawButtonPress(e) => (e.sourceid, true, 0.0),
            Event::XinputRawMotion(e) => (e.sourceid, false, devices.way(&s, e)),
            _ => continue,
        };
        if devices.of_programs(&s, source) || glow::stopped() || dir().join("ended").exists() { continue }
        if crate::ask::open() { asked = Some(Instant::now()); continue }
        if !used {
            if asked.is_some_and(|a| a.elapsed() < AFTER_ANSWER) { continue }
            if began.elapsed() > KNOCK.1 { (way, began) = (0.0, Instant::now()) }
            way += far;
            let new = now(|t| t.is_none());
            if way < KNOCK.0 && new { continue }
            touched(false, 0);
            if new { clear_the_way(&s) }
            continue
        }
        let button = matches!(e, Event::XinputRawButtonPress(_));
        let at = if button { s.pointer_at() } else { None };
        if let (Some(r), Some(p)) = (*SIGN.lock().unwrap_or_else(|e| e.into_inner()), at) { if r.has(p.0, p.1) { over(); continue } }
        if let (Some((r, card)), Some(p)) = (*BUTTON.lock().unwrap_or_else(|e| e.into_inner()), at) { if r.has(p.0, p.1) { touched(true, 0); crate::said::open(&card); continue } }
        // first the turn, then the question in which window it was, which takes a moment
        touched(true, 0);
        touched(true, match at { Some((px, py)) => s.window_at(px, py).unwrap_or(0), None => s.active() });
    }
}

/// The devices through which programs press, and where those that report places were last.
#[derive(Default)]
struct Devices { known: Vec<(u16, bool, bool)>, last: std::collections::HashMap<u16, (f64, f64)> }
impl Devices {
    fn get(&mut self, s: &X, id: u16) -> (bool, bool) {
        if !self.known.iter().any(|k| k.0 == id) {
            let all = s.c.xinput_xi_query_device(xi::Device::ALL).ok().and_then(|c| c.reply().ok()).map(|r| r.infos).unwrap_or_default();
            self.known = all.iter().map(|d| (d.deviceid, String::from_utf8_lossy(&d.name).contains("XTEST"),
                d.classes.iter().any(|c| matches!(&c.data, xi::DeviceClassData::Valuator(v) if v.number < 2 && v.mode == xi::ValuatorMode::ABSOLUTE)))).collect();
            // not told any more: it counts as theirs
            if !self.known.iter().any(|k| k.0 == id) { self.known.push((id, false, false)) }
        }
        self.known.iter().find(|k| k.0 == id).map_or((false, false), |k| (k.1, k.2))
    }
    fn of_programs(&mut self, s: &X, id: u16) -> bool { self.get(s, id).0 }
    /// How far it was moved: a mouse tells steps, a tablet or a touch screen places.
    fn way(&mut self, s: &X, e: &xi::RawMotionEvent) -> f64 {
        let absolute = self.get(s, e.sourceid).1;
        let mut given = e.axisvalues.iter().map(|v| f64::from(v.integral) + f64::from(v.frac) / 4_294_967_296.0);
        let mut axis = |n: u32| if e.valuator_mask.first().is_some_and(|m| m & (1 << n) != 0) { given.next() } else { None };
        let (dx, dy) = (axis(0), axis(1));
        if !absolute { return dx.unwrap_or(0.0).abs() + dy.unwrap_or(0.0).abs() }
        let was = self.last.get(&e.sourceid).copied();
        let at = (dx.or(was.map(|w| w.0)).unwrap_or(0.0), dy.or(was.map(|w| w.1)).unwrap_or(0.0));
        self.last.insert(e.sourceid, at);
        was.map_or(0.0, |w| (at.0 - w.0).abs() + (at.1 - w.1).abs())
    }
}

// ----- in a command: the one who waits -----
/// Whether the computer is theirs at this moment.
pub fn theirs() -> bool { !crate::screen::private() && dir().join(TURN).exists() }
/// The pointer is not where it was put: is it them? The one who watches may need a moment more.
pub fn theirs_soon() -> bool { (0..5).any(|i| { if i > 0 { sleep(15) } theirs() }) }
/// Nothing was pressed yet, so the command begins again when it is the agent's turn.
pub fn fail() -> Fail {
    Fail::new(CODE, "the person is using the computer; nothing was pressed").next("wait, or ask them")
}
/// Whether a command is waiting for them, so that its time does not run.
pub fn waiting_in(group: i32) -> bool {
    std::fs::read_to_string(dir().join(WAITING)).ok().and_then(|p| p.trim().parse::<i32>().ok()).is_some_and(|p| p > 0 && unsafe { libc::getpgid(p) } == group)
}
pub fn waited_for() -> bool { dir().join(WAITING).exists() }

static WAITED: Mutex<Duration> = Mutex::new(Duration::ZERO);
pub fn waited() -> Duration { *WAITED.lock().unwrap_or_else(|e| e.into_inner()) }
/// They agreed to what this command is about to do: when it has to wait for them after that, they are not asked again.
static AGREED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn agree() { AGREED.store(true, std::sync::atomic::Ordering::Relaxed) }
pub fn agreed() -> bool { AGREED.load(std::sync::atomic::Ordering::Relaxed) }
/// For the agent, once the command is done: that there was a pause, and what it may have changed.
pub fn tell() {
    let long = waited();
    if !long.is_zero() { println!("NOTE the person used the computer meanwhile: this waited {} s for them, then went on. What they opened or moved is theirs", long.as_secs().max(1)) }
}

/// Waits until it is the agent's turn. True when that took any time.
pub fn give_way() -> R<bool> {
    if !theirs() { return Ok(false) }
    // the time limit of the command is for its own work
    let limit = unsafe { libc::alarm(0) };
    let start = Instant::now();
    glow::unframe();
    let _ = std::fs::write(dir().join(WAITING), std::process::id().to_string());
    let mut stamped = None::<Instant>;
    let fields = crate::noticed::look();
    let r = loop {
        // they told the agent something: it hears that before it goes on
        if !theirs() { break crate::said::heard(true).map(|()| true) }
        if start.elapsed() > LONGEST {
            break Err(Fail::new("PERSON_BUSY", format!("the person has been using the computer for {} minutes, so this was not done", LONGEST.as_secs() / 60))
                .next("ask in the chat when it suits them, or work on the second screen: `hand screen -- COMMAND`"))
        }
        if stamped.is_none_or(|t| t.elapsed().as_secs() >= 2) {
            // the one who watches is gone, and with it the turn
            if glow::gone() { over(); break Ok(true) }
            let _ = glow::stamp("until", 60.0);
            if glow::held() { let _ = glow::stamp("hold", glow::HOLD); }
            stamped = Some(Instant::now());
        }
        sleep(30);
    };
    let _ = std::fs::remove_file(dir().join(WAITING));
    if r.is_ok() { crate::noticed::compare(fields) }
    *WAITED.lock().unwrap_or_else(|e| e.into_inner()) += start.elapsed();
    if limit > 0 { unsafe { libc::alarm(limit.max(30)) }; }
    r
}

/// Whether they pressed or typed anything in this window since then.
pub fn used_since(w: u32, t: SystemTime) -> bool { std::fs::metadata(dir().join(format!("touched-{w}"))).and_then(|m| m.modified()).is_ok_and(|m| m >= t) }

/// When control is taken anew, what was before is over.
pub fn begin() { crate::said::forget(); crate::noticed::forget(); let _ = std::fs::remove_file(dir().join(OWN)); }
/// At the end: the window they worked in meanwhile, if it is still there.
pub fn own(s: &X) -> Option<u32> {
    let w = std::fs::read_to_string(dir().join(OWN)).ok()?.trim().parse().ok()?;
    (!theirs() && s.active() != w && s.windows().contains(&w) && !s.minimized(w) && !s.is_backdrop(w)).then_some(w)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn who_works_is_waited_for_longer_than_who_moved_the_mouse() {
        let t = Instant::now();
        let at = |ms: u64| t + Duration::from_millis(ms);
        let mut a = Theirs { last: t, used: false, gap: Duration::ZERO };
        assert_eq!(a.left(at(2500)), Duration::ZERO);
        a.touch(at(1000), false);
        assert!(!a.left(at(3400)).is_zero() && a.left(at(3500)).is_zero(), "each touch begins the count anew");
        a.touch(at(3000), true);
        assert_eq!(a.rest(), USED);
        // a pause of 7 s in which they read: the next one may be as long
        a.touch(at(10_000), true);
        assert_eq!(a.rest(), Duration::from_secs(14));
        a.touch(at(60_000), true);
        assert_eq!(a.rest(), SLOWEST);
    }
}
